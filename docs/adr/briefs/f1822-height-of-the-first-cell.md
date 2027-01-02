# F-1822: the height of the first cell and the friction of k_omega_sst

Goal: on a wall-resolved mesh the friction of `k_omega_sst` is 7 percent low with the first cell centre at y+ 1, and 3 percent at 0.3, because omega falls as 1/y^2 and the flux between two cell centres carries too much of it outwards (found under F-1808). Say so in the docs, give a hint at the end of such a run, and offer an opt-in key if it holds on flows other than the pipe it was found on.

Reading: ADR 1878 (seen before), ADR 1616, `crates/rcfd-turb/src/sst.rs`.

Two parts: docs and hint in any case; the key only when the flat plate and the channel with a pressure gradient pass. No default changes, no stored value changes.

## Reading list

- crates/rcfd-turb/src/sst.rs 45238
- crates/rcfd-api/src/wall_opts.rs 10095
- docs/adr/1616-f1488-registration-sst-wall-omega-production-bounded.md 22508
