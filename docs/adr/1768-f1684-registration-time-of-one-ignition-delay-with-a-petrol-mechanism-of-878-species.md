# ADR 1768: F-1684 registration: the time that one ignition delay takes with a petrol mechanism of 878 species

Status: **REGISTERED 2026-12-31, before the run.** Results go in addenda at the end; nothing above them is changed after the run.

Written by Claude Opus 5.6 (`claude-opus-5-6`), a background agent of the lead, under version 10 of the [agent rules](../process/agent-rules.md).

Size (agent): partial; 1; 0; 0; 60000

## Question

F-1684 asks for a petrol chemistry that is small enough to calculate flames and knock with. One way is that rcfd reduces a large mechanism itself.
A reduction calls for many ignition delays of the large mechanism. How long does one take with rcfd as it is? This step measures one. It reduces nothing and claims no agreement with a measurement.

## Mechanism

The iso-octane mechanism of Lawrence Livermore National Laboratory (LLNL-MI-421507, review and release of 16 December 2009): 878 species, 3796 reactions, iso-octane and heptane, no toluene, no transport data.

- Source: repository LLNL/zero-rk, commit `3ef668d6cdbca3f50b1c0ab9747abe3562f8cb5f`, directory `data/mechanisms/iso-octane/species874`.
- `ic8_ver3_mech.txt`: 349854 bytes, SHA-256 `3deb7ed8b5444648d78bc14758f7bea190b41e230afa71802ea55932008a46df`.
- `prf_v3_therm_dat.txt`: 482862 bytes, SHA-256 `12df7996b0f988e100d69e855fafc43028f8450e89ec8aac6b9680d6fd55d663`.
- Licence: BSD 3-Clause, the licence of the repository. The mechanism file names no licence of its own.

The files are not added to rcfd.

## Run

Iso-octane and air (O2 and N2, 1 to 3.76) at equivalence ratio 1.0, 900 K and 40 atm; closed vessel of constant volume without heat loss; the default tolerances; end at 0.1 s or after the ignition (rise of 200 K).
The state is one of those at which knock begins. One run, release build, one thread, at low priority on the maintainer's computer, which does other work at the same time. The figure is therefore an upper estimate for a free computer.
The run is stopped after 90 minutes. The memory must stay below 4 GB.

Reported besides the time: the delay, the number of accepted steps, the largest memory, and the time of one evaluation of all rates. They only explain the figure.

## What the figure will mean

The rules assume 100 states for a reduction or for a knock table, four at a time. Trial mechanisms during a reduction are smaller and cost less.

| Time of one delay | Reading |
|---|---|
| at most 5 minutes | about 2 hours for 100 states: our own reduction is in reach with rcfd as it is |
| 5 to 60 minutes | up to a day for 100 states: in reach, but the derivatives and the matrices come first |
| more than 60 minutes, or stopped | not in reach before that work is done |

## Addendum 1 (2026-12-31): the run

**Stopped after 90 minutes without an end.** By the registered table: not in reach before the derivatives and the matrices are worked on. One delay takes more than 90 minutes; how much more is not known, because the program printed nothing on the way.

| Figure | Value |
|---|---|
| Species, reactions read | 878, 3796 |
| Largest memory | 0.13 GB |
| One evaluation of all rates | 0.18 ms, so about 0.16 s for the derivatives by differences |
| One factorisation of a dense matrix with 2637 rows (three stages of 879), filled with made-up numbers | 13.3 s |

rcfd factorises such a matrix at almost every change of the length of the step. 90 minutes are time for at most about 400 of them. So the **matrix** takes the time, and the derivatives by differences are a small part, about one hundredth of a factorisation.
That is not what the note of F-1684 assumed, which put the derivatives beside the matrix as a cause.

### Recommendation

Do our own reduction, but the solver of the matrix first, as an item of its own:

1. Transform the three stages into one real and one complex system of 879 rows (Hairer and Wanner, section IV.8, not read by me). By operation count that is about a fifth of the work, with the same method.
2. Then a sparse factorisation. Most species react with few others, so most entries should be zero. How many is not counted yet; that count is the first thing to do.

After that this run is repeated. Only then can the time of a reduction be given. Calculated derivatives can wait.
