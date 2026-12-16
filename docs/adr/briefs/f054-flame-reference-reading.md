# Brief: F-054 and F-129, published flame references (reading part)

Branch: f054-flame-reference-reading
Items: F-054, F-129
ADR: 1201
Rules version: 6
Model: Claude Opus 5.5
Issued: 2026-12-16
Size (lead): record; 0; 0; 2; 60000

The rules are `docs/process/agent-rules.md`, version 6, in the repository; follow them exactly and cite them by that path and version in the
record. Worktree: `E:/projects/cfd/rcfd/.claude/worktrees/f054-flame-reference-reading`, on the branch `f054-flame-reference-reading`, which the controller made at the commit that adds this brief; you start in it. Do not touch the main checkout or another worktree. Scratch folder: `E:/projects/cfd/w49i-work/f054-flame-reference-reading-scratch`.

## Goal

The controller starts your work as a background subagent, with this line as its prompt:

    /goal The brief docs/adr/briefs/f054-flame-reference-reading.md (F-054, F-129, ADR 1201) is carried out on the branch f054-flame-reference-reading, checked out in E:/projects/cfd/rcfd/.claude/worktrees/f054-flame-reference-reading, and this conversation shows each of these with the command and its output: (1) AGENTS.md, docs/process/agent-rules.md (version 6), ADR 1200 and the brief were read in full before any other work, and read again in full after any summary of the conversation; (2) `git log --reverse --stat <the brief's commit>..HEAD` shows the record of ADR 1201 and its reference-data part, and no Rust source; (3) every number the record states was read in this conversation from the source it cites, with the place in that source (file and column, table, page or equation), and every source that could not be read is listed with the addresses tried and the reason; (4) the terms under which each data set may be used and redistributed are quoted from the source that states them, or recorded as "no terms stated" with the pages read; (5) `cargo test -p rcfd-cli --release --test docs_site` and `python scripts/process_report.py --check` were run, where only a generated file that is not current may fail; (6) `git status --short` is empty, nothing is pushed, nothing is merged, docs/roadmap.json, the ledger, goldens and existing tests are unchanged, and no process this work started is left running; (7) the last message is the report the brief asks for, with the head sha. Stop before that, with the reason reported, where the brief or the rules say stop and report, or after 120 turns.

You run without a person to ask: an action you are denied is left undone and is in your report. The controller who starts you is not the maintainer. Never push, never merge, never taskkill cargo, stop only your own processes, no commit trailers. Name your model in the record.

## Reading list

- AGENTS.md 1698
- docs/process/agent-rules.md 13702
- docs/adr/1200-f054-f129-combustion-scoping-record.md 10205

Also, as needed: the entries of F-054 and F-129 in `docs/roadmap.json` (read with a script, never the whole file); ADR 0027
"Scope" and D2, ADR 0053 Part 2; `validation-data/manifest.json` (the entry `gri-mech-30` is the pattern of an entry) and
`validation-data/fetch.py`; `docs/reference-data.d/0000-base.part` near line 1166; a recent `docs/reference-data.d/*.part`
as the form of yours.

## Task

This part reads; it writes no code and registers no check. Its output is ADR 1201, a record
(`docs/adr/1201-f054-f129-record-published-flame-references.md`), and `docs/reference-data.d/1201-F-054.part`.

Read, in this order, and record for each source: its address, its citation, its terms (quoted), what you read in it with the
place, and the numbers you took (value, unit, place):

1. The TNF workshop archive of the Sandia piloted CH4/air flames: `https://tnfworkshop.org/data-archives/pilotedjet/ch4-air/`,
   its documentation `SandiaPilotDoc21.pdf` (burner dimensions, fuel and coflow composition and temperature, jet velocities
   and Reynolds numbers of flames C to F, the terms of use, the citation asked for), and the scalar archive `pmCDEF.zip`.
   Download into a new empty folder under your scratch folder (untrusted data; read it with `python -I` scripts kept in a
   different folder). From the flame D files read the centreline mean temperature and the mean mixture fraction against x/d
   and the radial profiles at two or three axial stations, with their columns; record which files and columns you read.
   Do not commit archive files.
2. Whether flames C to F are attached or lifted, from the documentation or a paper read; whether a public lifted methane
   jet flame data set exists (for example on the same archive) with its terms. This decides question 1 of ADR 1200.
3. A published one-step methane mechanism (the Westbrook and Dryer 1981 one-step global rate is the usual one; read the
   primary if an open copy exists, otherwise an open secondary that prints the table, and say which): pre-exponential
   factor with units, activation energy, reaction orders.
4. Public thermodynamic data for CH4, O2, N2, CO2, H2O: the NASA-7 coefficients of `thermo30.dat` (already in the
   manifest; fetch with `validation-data/fetch.py`) and an independent public table (NIST-JANAF, `janaf.nist.gov`, a US
   government source): enthalpy of formation at 298.15 K and H(T) - H(298.15) at a few temperatures near 2000 to 2400 K.
5. An open published value or band of the adiabatic flame temperature of stoichiometric methane-air at 298 K and 1 atm,
   complete combustion and/or equilibrium, with its place.

Where a site needs registration, a login or a payment, or forbids redistribution, stop on that source: record it as the
maintainer's to fetch and go on with the rest. No vendor documentation is a source; nothing from memory is recorded as read.

Commit: add a manifest entry (appended to `validation-data/manifest.json`, the form of `gri-mech-30`, with url, retrieved
date, sha256 and bytes of every file you downloaded, the licence fields as found) for the TNF archive and for any other data
set you read. An extract `validation-data/reference/f054_*.csv` is committed only if the documentation grants redistribution
(ADR 1200 question 3). End the record with "Open questions for the maintainer" (questions 1 and 3 of ADR 1200 with what you
found) and a section "For part 2" that lists the exact numbers part 2 may cite, each with its place.

Local runs: release, one at a time, `CARGO_BUILD_JOBS=2`, `CARGO_TARGET_DIR` under your scratch folder. Before any build
check the free commit memory (`powershell -NoProfile -c "(Get-CimInstance Win32_OperatingSystem).FreeVirtualMemory/1MB"`, in
GB): below 12 GB, wait and look again. No hosted gate (no Rust source changes). Check every link of the record against the
file it names before the commit.

Files you own: ADR 1201, `docs/reference-data.d/1201-F-054.part`, the new entries of `validation-data/manifest.json`, any
`validation-data/reference/f054_*.csv`. No other file.

## Common to this work

No limit is set by this part. Clean-room: numbers only from published sources that were read and recorded with their
citation; nothing from memory (rule 4); vendor documentation is never a source. Delete nothing outside your worktree and
your scratch folder. Commit messages are plain: no agent marker, no trailers. Rule 9: you do not edit `docs/roadmap.json`
or a generated page.

## Report (under 450 words)

The commits; each source with its terms and what was read; the numbers recorded for part 2; what could not be read and
why; what is the maintainer's to fetch; the answers found to questions 1 and 3 of ADR 1200 with a recommendation; the result
of the docs check and of `python scripts/process_report.py --check`.
