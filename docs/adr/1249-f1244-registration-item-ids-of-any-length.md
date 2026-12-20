# ADR 1249: F-1244 registration: item ids of any length in the process scripts

Status: **REGISTERED 2026-12-20, written before any code of F-1244 and before any run of its checks.** Results go in
addenda at the end; nothing above them is changed after a run.

Written by Opus 5.5 (`claude-opus-5-5`), a background agent of the lead. It answers the brief
`docs/adr/briefs/f1244-item-id-digit-width.md` ([the brief](briefs/f1244-item-id-digit-width.md)) and follows
`docs/process/agent-rules.md` ([the rules](../process/agent-rules.md)), version 7. Branch `f1244-item-id-digit-width`,
base 3e9799b6efc0c24a208eb1865c698c4da4f75bf1, worktree `E:/projects/cfd/rcfd/.claude/worktrees/f1244-item-id-digit-width`,
scratch folder `E:/projects/cfd/w49i-work/f1244-item-id-digit-width-scratch`.

Size (agent): done; 0; 0; 0; 80000

(Expected done; no further registration; no heavy run (Python only); no question for the maintainer; about 80 000
bytes read.)

## The acceptance (F-1244, read in full from `docs/roadmap.json`)

> Every limit not stated here is registered in the ADR before the run, and no limit here is amended after the first
> run: a missed limit makes the item partial. (1) Every pattern in scripts/ and .github/ that matches an item id (F-)
> or a range of them with a fixed digit count is listed in the ADR before any edit, found by a registered search and
> counted; every one is fixed to match ids of any length, and the same search after the fix finds 0. (2) A self-test
> feeds text naming F-102, F-1021, F-1021 to F-1025 and F-99 to F-101 and asserts the exact id set; it fails on the
> base commit at that assertion and passes 3 of 3 after the fix, retries 0. (3) The weekly report's count of priority
> items not done is shown on the base commit and after the fix, and the after value equals the count from an
> independent one-off script registered in the ADR, exactly. (4) Every other change to generated output
> (process_report.py --write and the roadmap pages) is shown and each changed line is traced to the fix; any line not
> traced makes the item partial. (5) process_report.py --check ends with 0 failures and every scripts self-test passes
> N of N on the first run. No test is skipped, removed or weakened, and no existing test is edited without its own
> commit listed for the maintainer.

The brief adds (maintainer, 2026-12-20): every count N of N, retries 0, a re-run counts as a failure, no limit amended
after the first run, anything missed makes the item partial.

## What was read

AGENTS.md, the rules (version 7) and the brief, whole. Of `scripts/process_report.py`: `read`, `priority`, `sec_j`,
`sec_l`, `main`; of `scripts/push_main.py` lines 118 to 200; the heads of `scripts/gate_attribute.py`,
`scripts/adr_test_index.py`, `scripts/render_roadmap.py` (`schema_problems`); `scripts/test_process_report_f1198.py`
lines 1 to 40 and its mutation patch, for the form; `scripts/test_push_main.items.mutation.patch`; the priority
statement of `docs/ROADMAP.md`; ADR 1247 lines 1 to 120, for the form. No published source is needed: the item is a
correction of regular expressions against the repository's own id format. No vendor document was read.

## The registered search (clause 1)

`python E:/projects/cfd/w49i-work/f1244-item-id-digit-width-scratch/search_ids.py <worktree>`: over every file of
`git ls-files scripts .github` that reads as UTF-8, every line, every match of the regular expression `ITEM` below, one
count per match. `ITEM` is an `F-` (also written `F\-`, `[Ff]-` or `[fF]-`), optionally followed by `(` or `(?:`, then
a digit class (`\d` or `[0-9]`) followed by a bounded quantifier `{n}` or `{n,m}` or by a second digit class. `{n,}`
and `+` have no upper bound and are not counted. The script asserts, before it searches, that `ITEM` finds
`F-\d{3}`, `F-(\d{2,4})`, `F-[0-9]{3}`, `[Ff]-\d\d`, `F-(?:\d{1,4})` and does not find `F-\d+`, `F-(\d+)`, `F-\d{3,}`,
`F-[0-9]{3,}`, `F-{int(n):03d}` (the negative and positive controls of the search). Its full text:

```python
import re, subprocess, sys
root = sys.argv[1]
DIG = r"(?:\\d|\[0-9\])"
BOUND = r"(?:\{\d+(?:,\d+)?\}|" + DIG + ")"
ITEM = re.compile(r"(?:F|\[Ff\]|\[fF\])\\?-\((?:\?:)?" + DIG + BOUND + r"|(?:F|\[Ff\]|\[fF\])\\?-" + DIG + BOUND)
LOWER = re.compile(r"(?<![A-Za-z\\])f\(?" + DIG + BOUND)
for good in (r"F-\d{3}", r"F-(\d{2,4})", r"F-[0-9]{3}", r"[Ff]-\d\d", r"F-(?:\d{1,4})"):
    assert ITEM.search(good), good
for bad in (r"F-\d+", r"F-(\d+)", r"F-\d{3,}", r"F-[0-9]{3,}", r"F-{int(n):03d}"):
    assert not ITEM.search(bad), bad
files = subprocess.run(["git", "ls-files", "scripts", ".github"], cwd=root, capture_output=True, text=True, check=True).stdout.split()
n, low = 0, []
for f in files:
    try:
        lines = open(f"{root}/{f}", encoding="utf-8").read().splitlines()
    except (UnicodeDecodeError, OSError):
        continue
    for k, ln in enumerate(lines, 1):
        for m in ITEM.finditer(ln):
            n += 1
            print(f"{f}:{k}: {m.group(0)}")
        low += [f"{f}:{k}: {m.group(0)}" for m in LOWER.finditer(ln)]
print(f"COUNT {n}")
print("not counted (lowercase f):")
print("\n".join(low))
```

Run once at the base, before this file was written (listing is what clause 1 asks before any edit): **COUNT 11**, on
nine lines:

| # | Place (base) | Pattern | What it reads | Fix |
| --- | --- | --- | --- | --- |
| 1 | `scripts/adr_test_index.py:63` `ITEM_IN_SUBJECT` | `\bF-(\d{2,4})\b` | items in a commit subject | `\d{2,}` |
| 2 | `scripts/gate_attribute.py:39` `ITEM` | `\bF-(\d{2,4})\b` | items in a gate log line | `\d{2,}` |
| 3 | `scripts/process_report.py:803` (`sec_l`) | `\bF-\d{3}\b` | an item in a Studio spec's leading comment: F-1021 is not found at all | `\d{3,}` |
| 4, 5 | `scripts/process_report.py:1098` (`sec_j`) | `F-(\d{3}) to F-(\d{3})` | ranges of the priority statement: no four-digit range is expanded | `\d+` both |
| 6 | `scripts/process_report.py:1100` (`sec_j`) | `F-\d{3}` | ids of the priority statement: F-1021 is read as F-102 | `\d{3,}` |
| 7, 8 | `scripts/push_main.py:124` `STATUS_LIST` | `F-\d{1,4}` twice | the ledger's status list | `\d+` both |
| 9 | `scripts/push_main.py:137` (`parse_subject`) | `\bF-(\d{1,4})\b` | items of a merge subject | `\d+` |
| 10 | `scripts/push_main.py:169` (`brief_items`) | `\bF-(\d{1,4})\b` | items of a brief's `Items:` line | `\d+` |
| 11 | `scripts/render_roadmap.py:59` (`schema_problems`) | `F-\d{3,4}` | the schema check of an id | `\d{3,}` |

Each fix drops the upper bound and keeps the lower bound the pattern had. Derivation: an item id is `F-` and the item
number written with at least three digits (`f"F-{int(n):03d}"` in every script that writes one, and the schema check of
row 11), so a lower bound of three, or a smaller one a pattern already had, rejects nothing that is an id; an upper
bound rejects every id past it. The ranges (rows 4 and 5) take `\d+` so that a range written unpadded (`F-99 to F-101`)
is expanded too; the expansion already writes each id with `:03d`. Nothing else in these lines changes, and no other
line is edited.

Not counted, listed for completeness (the second list of the search): the lowercase branch and file-name form
`f<digits>` in `scripts/adr_test_index.py:46` (`f(\d{2,4})`, test-file stems), `scripts/push_main.py:160`
(`f\d{1,4}-`, the head of a branch name), `scripts/push_main.py:193` (`f(\d{1,4})`, items in an ADR file name), and the
same in `scripts/test_push_main.items.mutation.patch` lines 10 and 12. These are not `F-` patterns, which clause 1
defines, they read every id up to F-9999, and line 160 is the context of the committed mutation patch
`test_push_main.items.mutation.patch`, whose edit would be a maintainer step. They are left unchanged and proposed as a
follow-up.

ADR-number patterns fixed at four digits (the brief asks to list them): `rg -n '(ADR|adr).{0,40}\\d\{(1,)?4\}|\^\(\\d\{4\}\)|\[0-9\]\{4\}\)' scripts .github -g '!*.patch' -g '!*.md'`
gives 18 lines: `.github/workflows/ci.yml:241`; `scripts/adr_test_index.py:47, 48, 52, 59, 62, 72, 87`;
`scripts/gate_attribute.py:40`; `scripts/process_report.py:45, 79, 221, 306, 370, 799, 803`; `scripts/push_main.py:138,
190`; and `scripts/roadmap_proposals.py:42` (`ADR = re.compile(r"[0-9]{4}")`) beside them. ADR numbers are four digits
by the file-name form (`docs/adr/NNNN-...`, read by `ADR_FILE` with `^(\d{4})-`), so these patterns read the format;
none is meant for any width except `push_main.py:138` (`\d{1,4}`, written back with `:04d`), which is consistent with
the file names until ADR 9999. None is changed.

## The self-test (clause 2)

New file `scripts/test_process_report_f1244.py`, one test, `test_priority_ids_of_any_length`. It writes, in a temporary
directory, `docs/ROADMAP.md` holding only:

```
Current priority (set by the maintainer, 2026-12-20):
1. Text naming F-102, F-1021, F-1021 to F-1025 and F-99 to F-101.
```

and calls `process_report.sec_j(root, items, [], [], [])` with `items` the ids F-010, F-099, F-100, F-101, F-102,
F-103, F-1021, F-1022, F-1023, F-1024, F-1025, F-1026, each `status` `todo`, a title and an empty acceptance. The ids
of the lines `   F-... (todo)` of the result are collected and asserted equal to the exact set
{F-099, F-100, F-101, F-102, F-1021, F-1022, F-1023, F-1024, F-1025} (one `assertEqual` on sets; F-010, F-103 and F-1026
are decoys that are named by no id or range). `sec_j` exists at the base, so the test runs there and fails at that
assertion: at the base the code reads {F-101, F-102} (F-1021 read as F-102, no range expanded).

## The weekly count (clause 3)

`python scripts/process_report.py --weekly` in the worktree, the line `1. Priority items not done: N`, at the base code
and at the fix. The independent script, `python E:/projects/cfd/w49i-work/f1244-item-id-digit-width-scratch/count_priority.py <worktree>`,
uses no regular expression; its full text:

```python
import json, sys
root = sys.argv[1]
lines = open(f"{root}/docs/ROADMAP.md", encoding="utf-8").read().split("\n")
k = next(n for n, ln in enumerate(lines) if ln.startswith("Current priority"))
para = []
for ln in lines[k:]:
    if ln.strip() == "":
        break
    para.append(ln)
text = "\n".join(para)


def digits(s, at):
    e = at
    while e < len(s) and s[e].isdigit():
        e += 1
    return s[at:e], e


named, i = set(), 0
while True:
    i = text.find("F-", i)
    if i < 0:
        break
    a, e = digits(text, i + 2)
    i = e
    if not a:
        continue
    named.add(int(a))
    if text.startswith(" to F-", e):
        b, e2 = digits(text, e + 6)
        if b:
            named.update(range(int(a), int(b) + 1))
ids = {f"F-{n:03d}" for n in named}
items = json.load(open(f"{root}/docs/roadmap.json", encoding="utf-8"))
open_ids = sorted((x["id"] for x in items if x["id"] in ids and x["status"] != "done"), key=lambda s: int(s[2:]))
print(f"priority items not done: {len(open_ids)}")
print(" ".join(open_ids))
```

Both are run on the same `docs/ROADMAP.md` and `docs/roadmap.json` (those of the base; this item does not edit them).

## Generated output (clause 4)

At the base code (the commit of the self-test, before the fix) and at the fix, in the worktree, each once:
`python scripts/process_report.py --write`, `python scripts/render_roadmap.py`, `python scripts/roadmap_progress.py`.
After each, `git diff` of the tree is saved to the scratch folder and the tree is restored with `git checkout -- .`
(nothing of it is committed; rule 9). The two diffs are compared; every line that differs between them is a change made
by the fix and is traced to a row of the table above. Estimate: no line differs (the weekly list and `sec_l`'s spec
list are not written into a generated page).

## Checks

Each registered run is made once. Limits are the acceptance's own or exact.

| Id | Check | Limit | Source of the limit | Estimate | Margin | Kind |
| --- | --- | --- | --- | --- | --- | --- |
| S1 | the registered search at the base | lists every fixed-width `F-` pattern (11 found, listed above) | acceptance, clause 1 | 11 | exact | code verification |
| S2 | the same search at the fix | COUNT 0 | acceptance, clause 1 | 0 | exact | code verification |
| T1 | `python scripts/test_process_report_f1244.py` at the base code (the test committed, the fix not) | fails, at the `assertEqual` of the id set, with {F-101, F-102} read | acceptance, clause 2 | as stated | exact | code verification |
| T2 | the same at the fix, three runs | 3 of 3 OK, retries 0 | acceptance, clause 2 | 3 of 3 | exact | code verification |
| W1 | `--weekly` count at the base code, and at the fix | both shown | acceptance, clause 3 | 3 (the brief's review), then about 70 | n/a | code verification |
| W2 | the count at the fix against `count_priority.py` | equal, exactly | acceptance, clause 3 | equal | exact | code verification |
| G1 | the generated-output diffs of base and fix compared | every differing line traced to a row of the table; 0 untraced | acceptance, clause 4 | 0 differing lines | exact | unchanged default output |
| P1 | `python scripts/process_report.py --check` at the head | 0 failures; the one failure "generated file is not current: docs/adr/index.md" is not counted (the brief: "the page `docs/adr/index.md` not current is the lead's"; rule 7) | acceptance, clause 5; the brief | 0 | exact | code verification |
| P2 | `python -m unittest discover -s scripts -p "test_*.py"` at the head, one run | N of N pass (N as printed), no error, no skip added by this item | acceptance, clause 5; the brief | N of N | exact | code verification |
| P3 | `python scripts/roadmap_proposals.py check docs/roadmap/proposals/1249-F-1244.json`; `git apply --check` of every tracked `*.mutation.patch` | exit 0; every patch applies | rule 9; rule 16 and the F-1242 check | as stated | exact | code verification |

Rule 7's `cargo fmt`, `clippy`, `baseline_hashes` and `docs_site` do not apply: no Rust file and no page under `docs/`
other than this ADR and the proposal are changed. No existing test, golden, hash table, mutation patch or workflow step
is edited.

### Negative controls and planned mutations (rule 16)

- Negative control of the self-test: T1 (the base code).
- Negative and positive controls of the search: the assertions in the script; S1 at the base.
- M1 (committed as `scripts/test_process_report_f1244.mutation.patch`, first line
  `# expect-fail: python scripts/test_process_report_f1244.py`): row 6 back to `F-\d{3}`. Must fail: the id set
  (F-1021 read as F-102 again).
- M2 (scratch copy only): rows 4 and 5 back to `F-(\d{3}) to F-(\d{3})`. Must fail: the id set (F-1022 to F-1024 and
  F-099, F-100 missing).

Each mutation is applied once in the worktree, its command run once and reverted with `git apply -R`.

## Decision rule

Done if every row S1 to P3 meets its limit on its one run and M1 and M2 are caught. Any row missed or not run, or any
untraced line of G1, makes the item partial (the acceptance and the brief); a missed row becomes a `*_known_miss` or
is recorded with its number, and no limit above is changed.

## Not covered

The lowercase `f<digits>` branch and file-name patterns and the ADR-number patterns (listed above, unchanged). Callers
outside `scripts/` and `.github/` (the Studio, the crates) are not searched. `adr_test_index.py --out` writes no
tracked page and is not run for G1. No hosted run.

## Addendum 1: results (2026-12-20)

Commits after the registration (f2038de9a): the self-test (code at the base), the fix of the 11 patterns, the committed
mutation M1. Each registered run was made once; nothing was re-run.

| Id | Limit | Measured | Met |
| --- | --- | --- | --- |
| S1 | lists every fixed-width `F-` pattern | COUNT 11, the eleven of the table above | yes |
| S2 | COUNT 0 | COUNT 0 (the lowercase second list unchanged: 5 lines, as registered) | yes |
| T1 | fails at the id-set `assertEqual`, {F-101, F-102} read | exit 1 at line 30, the `assertEqual`; missing F-099, F-100, F-1021 to F-1025, nothing extra, so {F-101, F-102} read | yes |
| T2 | 3 of 3 OK, retries 0 | 3 of 3 OK | yes |
| W1 | both shown | base: `1. Priority items not done: 3`; fix: `1. Priority items not done: 70` | yes |
| W2 | equal to `count_priority.py` | 70 and 70; the two id lists equal | yes |
| G1 | 0 untraced lines | the `git diff` after `process_report.py --write`, `render_roadmap.py` and `roadmap_progress.py` is the same at base and fix (0 differing lines, `index` lines aside); both hold only the row of this ADR in `docs/adr/index.md`, which the fix does not cause | yes |
| P1 | 0 failures but the not-current `docs/adr/index.md` | see below | see below |
| P2 | N of N, no skip added | 547 run, 536 passed, 0 failed, 0 errors, 11 skipped; the 11 are conditions in existing files (`skipIf`/`skipUnless` in 13 existing test files, none edited) and this item adds no skip | yes, with the 11 named |
| P3 | proposal check exit 0; every patch applies | exit 0; 353 of 353 tracked `*.mutation.patch` apply | yes |

Mutations: M1 (row 6 back to `F-\d{3}`, committed as `scripts/test_process_report_f1244.mutation.patch`): the test fails
at the id set, F-1021 to F-1025 missing. M2 (rows 4 and 5 back to `\d{3}`, scratch): fails at the id set, F-099, F-100,
F-1022 to F-1024 missing. Both caught.

Deviations: none. Not run: hosted CI; callers outside `scripts/` and `.github/`.

Size (actual): done; 0; 0; 0; 90000

Decision by the registered rule: **done** (every row met, both mutations caught), subject to P1 below.

Open questions for the maintainer: none.

### For the lead: roadmap entries

> Status: done.

> ADR 1249, 2026-12-20, done: the 11 fixed-width F- id patterns of scripts/ (process_report, push_main, gate_attribute, adr_test_index, render_roadmap) found by the registered search now match ids of any length and the search finds 0; the self-test fails on the base (reads F-101, F-102) and passes 3 of 3; the weekly count of priority items not done goes from 3 to 70, equal to the independent count; generated output unchanged by the fix.

> Follow-up: "Lowercase f<digits> branch and file-name patterns of the process scripts match item numbers of any length", deps F-1244, acceptance: the three patterns listed in ADR 1249 (adr_test_index.py:46, push_main.py:160, push_main.py:193) match item numbers of any length; a self-test with f10021 asserts the exact item set, fails on the base and passes 3 of 3; scripts/test_push_main.items.mutation.patch is refreshed in its own commit listed for the maintainer and still fails its test; every other limit is registered in the ADR before the run.

The same entries are in `docs/roadmap/proposals/1249-F-1244.json`.

P1, measured after the commit of this addendum: `python scripts/process_report.py --check` gives 1 failure, "generated
file is not current: docs/adr/index.md", the one registered as not counted (the lead's, rule 7); 0 other failures. Met.
