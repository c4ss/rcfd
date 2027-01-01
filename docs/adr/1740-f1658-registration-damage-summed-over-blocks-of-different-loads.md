# ADR 1740: F-1658 registration: damage summed over blocks of different loads

Status: **REGISTERED 2026-12-30, written before any code of F-1658 and before any run of its checks.** Results go in addenda at the end; nothing above them is changed after a run.

Written by Claude Opus 5.6 (`claude-opus-5-6`), a background agent of the lead. Brief: [f1658-damage-blocks](briefs/f1658-damage-blocks.md). Rules: [agent-rules.md](../process/agent-rules.md), version 10. Base: 8aa4596a7, the branch of F-1656, which holds F-1628, F-1640, F-1645 and F-1665. Scope: ADR 1738.

Size (agent): done; 0; 0; 0; 300000

Read: ADR 0449, 1709, 1721, 1737 and 1747; `solid_case/fatigue_states.rs`, `strength.rs`, `states_contact.rs`, `temperature.rs`, `places.rs`; `fatigue.rs` and `mat_table.rs` of `rcfd-fem`.

## The problem

A part sees different loadings, each many times: few hard ones, many soft ones, some of them hot. `[fatigue.states]` counts one pass through the states as one cycle of the worst pair. A user has to guess which share of the life runs at the highest load.

## The table

```text
[damage]
below_endurance = "same_slope"      # or "no_damage"
allowed_sum = 1.0

[damage.blocks.hard]
states = ["loaded", "rest"]
cycles = 2.0e3
factors = { press = 1.5 }
uniform_temperature = 450.0         # or temperature_file = "hard.csv"

[damage.blocks.soft]
states = ["loaded", "rest"]
cycles = 1.0e6
```

- **D1, a table of its own** beside `[fatigue.states]`, with a schema of its own, as `[temperature]` has. So no stored digest of the solid settings moves.
- **D2, a block** names two or more states of `[fatigue.states]` and how many cycles of them come in one pass through all blocks. `factors` multiplies single loads of these states in this block. `uniform_temperature` or `temperature_file` takes the place of the field of `[temperature]` in this block, for the states that name `"temperature"`. Every state must be in a block.
- **D3, what is solved.** A state with a factor or a field of its own is a state of its own, named `<block>.<state>`; without them it keeps its name and is solved once for all blocks. The report and the `.vtu` have these states where they had those of the file. What they said of the worst pair, its life, damage and safety, is now over all of them: it is the largest cycle of the whole pass and no sum.

## The sum

- **D4, within a block:** at each place of F-1665 the pair with the shortest life, with mean, strengths and temperatures as `[fatigue.states]` judges a pair. The block gives `cycles / N`.
- **D5, between blocks:** the pair with the shortest life among the pairs whose states stand in no block together. If its life is shorter than that of every block at this place, it gives `1 / N` more, once for each pass. The cycles of the blocks are not reduced for it, so the sum is not too small by this. If no such pair is worse than the blocks, they have no larger cycle between them. With four blocks or more, or an order that goes up and down more than once, a pass can hold more than one such cycle; only the largest is counted, and the report says so.
- **D6, below the endurance limit.** With `endurance` in the case, `below_endurance` is required: `"no_damage"` takes the life as endless there, `"same_slope"` goes on along the line, since after larger cycles small ones do count. Without an endurance limit the key is refused.
- **D7, the sum that is allowed,** `allowed_sum`, is 1 unless given. It must be above 0.
- **D8, the node** has the largest damage of its places.
- **D9, what comes out.** Report `damage`: `per_pass` at the worst node with `node`, `position` and, where materials meet, `material`; `blocks`: for each block its `share`, `life` (cycles), `amplitude`, `mean`, `states` and `temperature`; `between` the same for the cycle between blocks, or `null`; `passes`, the allowed sum over the damage; `allowed_sum`, `below_endurance`, `factor_on_loads`. With `fields = true` the `.vtu` gets `damage_per_pass`, `passes` and `damage_<block>`.

## The slope over temperature

- **D10, a column** `fatigue_exponent` in `[temperature.materials.<name>]`, linear between the rows like the others. `fatigue_strength_cycles` then uses the exponent of the row. `[fatigue] fatigue_exponent` is needed only where a material has no column.
- **D11, a pair between two temperatures.** With a slope that changes, the lowest strength and the steepest slope need not lie at one temperature, and which is worse depends on the stress. So the pair is judged at both temperatures and at every row between them, each with its own line, and the shortest life and the lowest safety count. This finds the worst of all temperatures on the way. With `S` the strength at the cycles where the column holds, `u` the ultimate strength, `m` the mean and `a` the amplitude, `ln N = ln N0 + (ln a - ln(1 - m/u) - ln S)/b`. Between two rows `S`, `u` and `b` are straight lines in the temperature. `-ln S` is convex, and so is `ln u - ln(u - m)` for `0 < m < u`; its second derivative is `1/(u - m)^2 - 1/u^2`. For Gerber the same holds with `m^2/u^2`. A convex function over the straight positive line `-b` has its largest value at an end. An endurance limit is taken at the same temperatures.
- **D12, a case without the column** takes the path it took, bit for bit.

## The factor on all loads

- **D13.** `factor_on_loads` is the largest factor `f` for which no place has more than the allowed sum at any factor up to it, when all `[loads]` of all blocks are multiplied by it. Temperature and preload are not loads here and stay. So the stress is `s0 + f s1`, with `s0` that of temperature and preload alone. If there is one, the program solves it too, for each field once.
- **D14, how it is found.** Without `s0` the damage grows with `f`, and a bisection finds it to 1e-12. With it 16 equal steps up to the smallest factor found so far are looked at first, since heat and load can work against each other. A mean at or above the strength counts as endless damage. With `"no_damage"` the sum can jump at the factor; then it is that of the jump.
- **D15, no factor** is given, with the reason in `factor_note`: with `[contacts]`, since the stress is no straight line in the loads there; if temperature and preload alone pass the allowed sum; and if no factor up to 1e9 reaches it.

## Contact, preload and friction

- **D16.** ADR 1738 lets blocks with contact be refused until F-1656 is there. It is the base of this branch, and its solve takes any list of states. So `[bodies]`, `[ties]`, `[contacts]` and `[preloads]` go in at once: each state of D3 has its own solve, from the tightened bodies, never a factor on a stress.
- **D17, friction:** with `state_path = "separate"` as above. `"cycle"` with `[damage]` is refused: each block would repeat on its own, and what the way from one block to the next leaves behind is not said by the file.

## Checks

New files `crates/rcfd-api/tests/solid_case_damage_f1658.rs` and `crates/rcfd-fem/tests/fatigue_lines_f1658.rs`.

| Check | Limit | Source | Estimate | Margin | Kind |
| --- | --- | --- | --- | --- | --- |
| A a bar under a pull with two blocks, one with a factor of 1.5: life and share of each block, the sum, the passes, with Goodman, at every node | 1e-10 relative | acceptance criterion; uniform stress, exact for the elements | 1e-13 | 1000 | closed form |
| B the cycle between two blocks whose stresses overlap in part: counted once, by hand; none where one block lies within the other | 1e-10 relative; `null` | as A | 1e-13 | 1000 | closed form |
| C strength, slope and ultimate strength over temperature, each block with its own field, one uniform and one from a file that varies along the bar: the sum at every node | 1e-10 relative | acceptance criterion | 1e-12 | 100 | closed form |
| D the library with a slope that changes, a table of four rows with a dip, and 200 pairs of random stresses and temperatures, Goodman and Gerber: the life against the shortest of 2001 temperatures on the way | never above it by more than 1e-12 relative; equal within 1e-12 to that of a row or an end | the proof in D11 | 1e-14 | 100 | closed form |
| E `factor_on_loads` put back as `factors` of every block: the damage, without heat and with a heat stress in a bar held at both ends, and with a preload | the allowed sum within 1e-6 relative | acceptance criterion | 1e-10 | 10000 | code verification |
| E2 the same with the heat stress multiplied too | must miss by more than 1 % | negative control | 10 % | 10 | negative control |
| F one block with one cycle: `per_pass` is one over the life of `[fatigue.states]`; every other entry of the report and every array of the case without `[damage]` | same bits | acceptance criterion; D3 | equal | exact | code verification |
| G an amplitude below the endurance limit beside one above it: both values of the key by hand | 1e-10 relative | as A | 1e-13 | 1000 | closed form |
| H the two bars with a gap of check B of F-1656, one block that leaves it open and one with a factor that closes it: the sum by hand; no factor, with the reason | 1e-5 relative | life goes with the power 11 of a stress good to 1e-6 as check B of F-1656 has it | 1e-8 | 1000 | closed form |
| H2 the stress of the first block multiplied by its factor, by hand | must miss H by more than 10 % | negative control | 100 % | 10 | negative control |
| I the refusals of D2, D6, D7, D10, D15 and D17 at their keys, and a file of a block outside the sandbox | all | the table | all | exact | input refusal |
| J the names of D3 and D9, the material at a shared node; the number of solves in the estimate | met | D3, D9 | met | exact | code verification |
| K every existing test, unedited, with the digests of the schemas of the base | 0 failed | rule 3 | 0 | exact | unchanged default output |

**Planted faults,** a patch each: (1) the cycle between blocks is not counted: B must fail. (2) the exponent of the hotter end alone is used on the way between two temperatures: D must fail. (3) the factor on the loads also takes the stress of the temperature: E must fail.

**Decision rule.** Done when A to K hold on every system the pull request runs on, E2 and H2 miss as stated and the three faults are caught; partial otherwise.

## Not covered

- Smaller cycles inside a block, which stay with F-1579, and more than one cycle between blocks for each pass.
- The order of the blocks. The linear sum does not know it; real metals do, which is what `allowed_sum` is for.
- A line with a second, flatter slope below the endurance limit.
- A heat solution for each block: a block takes a field, from a run of its own for example.
- The sum by both measures of the mean of F-1656 at once: it is that of `equivalent`.
- Friction in a cycle of blocks, and a factor on the loads with contact.

For the lead: roadmap entries

- F-1658: the proposal is `docs/roadmap/proposals/1740-F-1658.json`, written with the code.

## Amendment 1 (2026-12-30, before any run of the checks)

Writing the code showed five things the text above does not say or says too strongly. No limit changes.

- **D14, where the damage need not grow with the factor.** The text says that it does without heat or preload. That holds for a block, but not for the cycle between blocks: it is counted while it is worse than every block, and a block with a high mean can overtake it as the loads grow; the sum then falls by the damage of one cycle. So the 16 steps are also taken where two states stand in no block together. A place where the sum rises above the allowed one and falls again within one such step is not seen.
- **D13, given displacements** in `[constraints]` are no loads either. If one is not zero, its stress is part of `s0`.
- **D2, a factor below 0** turns a load round. A centrifugal load has no such direction, so there it is refused.
- **D9, names.** A block cannot be called `rate` or `per_pass`, since `damage_rate` and `damage_per_pass` are other arrays.
- **D10, one number for `endurance`** beside a slope over temperature is refused, as it is beside a strength over temperature since F-1640.

The check on the sandbox has a file of its own, `crates/rcfd-mcp/tests/damage_sandbox_f1658.rs`, since that program confines the files.

## Results 1 (2026-12-31, Windows, hosted run 52867601832, 35 test files by name)

179 tests passed, 5 are ignored in the source and 2 failed: check J of this record, and check F of ADR 1737 with its wrong hand value, which that record has corrected since. The three planted faults were caught.

| Check | Result |
| --- | --- |
| A, B, C, E, F, G, H, I, K | hold |
| D | holds: never above the samples by more than 4.0e-15; 6.3e-15 off the best row or end |
| J | **failed** at the material of the worst node, which the report did not name: see amendment 2 |

## Amendment 2 (2026-12-31, after results 1)

**The case of J asked for more than D9 says.** Its two materials had the same elastic data and the same expansion and differed only in their strength. For the stress they are one material, so no node has a stress of its own for each, and by F-1665 the report names a material only where that is so. The damage itself was right: the lower strength decided at the shared nodes too.

In the test the weaker material now has another expansion. The case stands at the reference temperature, so no stress changes. The built program then names it (`weak`), and does not without that change. No limit and no code of the program changed. The new J has not run as a test yet.

## Results 2 (2026-12-31, Windows, hosted run 52881986931)

The two test files that failed in results 1 pass, J of this record with the corrected case and F of ADR 1737 with the corrected hand value. With that every check A to K holds on Windows and the three planted faults were caught. **Decision:** partial, since Linux and the whole test list have not run; both run in the pull request.
