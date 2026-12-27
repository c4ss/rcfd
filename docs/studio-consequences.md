# What follows if Claude runs the windows

Research of 2026-12-24 for the maintainer, on the direction of [the scenes plan](studio-scenes-plan.md) (ADR 1532). The
maintainer agreed on 2026-12-26 to the proof, the limits of section 8 and the roadmap that follows from this page
([ADR 1594](adr/1594-the-roadmap-after-the-windows-record.md)); everything else here is a proposal.

How sure a statement is: **found** = a source or the code shows it; **opinion** = a source says it without measuring;
**inferred** = my own conclusion. Numbers in square brackets lead to the sources at the end.

## In short

1. **The direction holds, but the product moves.** It becomes the engine with its project folder and tools. Windows are one way to
   look at it.
2. **The big risk is a wrong result that looks right**, more than a wrong window. This needs work before more windows, whatever the
   trial says.
3. **Taking away the hand pages is well founded for looking around, and poorly founded for set-up.** No source I found shows that
   people do better without any way to change a value by hand. Keep one small way.
4. **The person needs few questions, asked by the engine**: cost, final deletion, pictures and files leaving the machine.
5. **Keep the desktop program.** A view inside the client is a good second outlet later. A browser product is not needed now.
6. **Solver work does not change.** Of 439 open items 399 stay as they are. The fan and the structural solver remain main goals.

## 1. What the product becomes

**The engine is the product; the windows are replaceable.** Scenes, the clock, events, sampling, who holds a control,
permissions and history must live in the engine and the project folder. Otherwise a second client, an export or a test sees
something different. *Why:* today the value under the mouse is worked out in the window (`FieldCanvas.tsx`) and the time lives
in `TimePanel.tsx`, so no tool can give the same number or the same moment. *How sure:* found in the code; the conclusion is
inferred. *Roadmap:* the proof already does this for scene, probe and clock. Undo of windows, permission and several clients
follow (F-1462, F-1465, F-1469).

**For whom.** `PRODUCT.md` names learners first. The change serves best the person who can say what they want but does not know
the program. It serves a beginner less than it seems: people often do not know what a system can do, how to ask, or how to judge
the answer [1]. Pupils who practised with an unrestricted chat model did 48 percent better in practice and 17 percent worse in
the exam without it; a version that gave hints did not show the loss [2]. *How sure:* found, but for school mathematics;
carrying it over to simulation is inferred. *Roadmap:* every window must be usable by hand, the engine must say what can be
shown (F-1464), and assumptions must be visible (F-1461).

**The shell.** Views inside the client exist as an open extension, MCP Apps: a page in a closed frame, with text for clients
without it [3]. The published list names Claude on the web and on the desktop, VS Code and others, but not Claude Code [4], and
a large field does not fit in a message. In a browser the Studio would need a new way to its data, because the desktop program
reads the files itself. *How sure:* found for the lists and the code, inferred for the conclusion; the lists change quickly.
*Roadmap:* desktop first, exported pages kept, one scene as an MCP App last (F-1470), all from the same scene file.

**What must work without a model.** Open a project, look around, replay, read values, stop a run, export, start a run from the
command line, go back. A model can be missing, slow, changed or too expensive. Small local models are not a replacement yet: in
one study models of one to three billion parameters reached 66 percent on tool calls and 56 percent over several turns [5]. *How
sure:* thin; larger local models were not covered. *Roadmap:* F-150 becomes a measurement of this.

## 2. Engine and tools

**The number of tools has to be managed.** In project mode the server offers 66 tools, about 82 kB of text, by a rule of thumb
about 20,000 tokens. The plan adds about 13. A vendor's own tests report that searching for tools instead of loading them all
saves about 85 percent of the room and raises the share of right choices from 49 to 74 percent for one model and from 79.5 to
88.1 for another [6]. Claude Code does this by default [7]; other clients may not. *How sure:* found, but measured by the
vendor. *Roadmap:* a size limit and a test of finding (F-1463). New objects and views become values of an argument, not new tools.

**Good tools are not enough.** On 15 visualisation tasks general coding agents completed 96 to 100 percent. One with ready-made
tools through MCP completed 51 percent, though with far less text. Agents that clicked through a program completed 27 to 40
percent [8]. The last figure speaks for the maintainer's direction, the middle one against taking its success for granted. *How
sure:* found; few tasks, other software, a model as judge. *Roadmap:* the scene must cover many cases with few tools, and
refusals must say what works instead.

**Each solver feature now has to deliver five things**: the case key, the tool that reaches it, the picture that suits it, the
refusal that names an alternative, and one sentence on what the result means and does not mean. Without menus a feature that no
tool names does not exist for the person. *How sure:* inferred. *Roadmap:* F-1464, built on the feature registry (F-1108, F-1111) so
that a solver item gains a few lines, not a second project.

**The protocol moved.** The revision of 2026-07-28 has no session and no handshake; state is named by handles in arguments, and
long tasks became an extension [9]. Our server repeats whatever version a client asks for, which the older rules do not allow
either: it must answer with one it supports [10]. *How sure:* found. *Roadmap:* F-1459 soon; F-1035 rewritten.

## 3. Trust

**A finished run is not a correct run.** On 30 urban wind tasks a base agent reached the full score for structure on 28 and
credit for the numbers on 6. With checks of the set-up, provenance and verification it was 17, at fewer steps [11]. A second
study speaks of a gap between "runs" and "acceptable" [12], and in a third the best share of physically right results was 34
percent [13]. *How sure:* found three times, with other software and partly older models; our own figure is unknown. *Roadmap:*
this is the strongest finding. Every value carries its state (F-1456), the engine must catch planted mistakes (F-1460), and F-1126
counts runs that finished but were wrong. The runaway that still ends as "finished" (F-1340) should be closed first.

**Explaining does not cure over-reliance.** In one study explanations raised acceptance whether the answer was right or wrong
[14]. Making people think first reduced over-reliance, but they liked it least [15]. Saying "I'm not sure" reduced it without
removing it [16]. Over 106 studies, person and machine together were on average worse than the better of the two alone, with
losses in decisions and gains in creating things [17]. *How sure:* found, in other fields. *Roadmap:* show the few assumed
values and what is not converged, instead of long explanations (F-1461). State uncertainty in the picture, not only in the chat.

**What a person confirms.** Too many questions get waved through: experienced users let an agent run without asking in over 40
percent of sessions [18]. In a study with 48 people, 81 percent preferred a few well-placed checks to one at the end, and tasks
took 13.5 percent less time [19]. *Conclusion (inferred):* ask only for a run above the budget, final deletion, overwriting a
change the client has not read, and pictures or files that leave the machine. The engine must hold the gate. If the model asks
"shall I?", that is politeness, not protection. *Roadmap:* F-1458, F-1462, F-1465.

**Shared control.** Studies of cockpits name three conditions for surprises: the machine acts without a direct order, people
misunderstand how it works, and it shows too little of what it does and will do next [20]. The plan's rule "the hand wins at
once" is right (found as a principle: easy to start and stop, a wrong guess must cost little [21]). It is not enough: the window
must always say who holds camera, clock and selection, and what comes next. I found no study on this question for windows moved
by a language model. *Roadmap:* in F-1423 for one client, F-1465 for several.

## 4. Safety

**Text in files can carry orders to the model.** Names of patches, solids and cases, log lines and headers of meshes reach the
client through our tools. Private data, foreign text and a way out together are the dangerous mix [22]; one rule is to allow at
most two of the three without a person [23]. Pictures can carry orders too [24]. There is no reliable cure. *How sure:* the
mechanism is well supported; for simulation files it is inferred. *Roadmap:* foreign text marked as such (F-1457), project borders
closed (F-1264, F-1265, F-1294), pictures only by permission (F-1462).

**An agent can start too much.** The server has options for limits, but without them an ordinary run has none. *How sure:* found
in the code. *Roadmap:* F-1458 now; for clusters (F-848) the same gate with the host in the question.

**Several clients.** Today one view file per project is overwritten by whoever comes last. The journal says who did what, which
is a good base. *How sure:* found in the code. *Roadmap:* F-1465.

## 5. Quality

**Two kinds of test, never mixed.** Scripted calls without a model prove that tools and windows work, and may block a pull
request. Trials with a model show whether a sentence leads to the right result. They vary, so they are repeated, recorded with
the model's version and never block. In one benchmark agents solved under half of the tasks once, and under a quarter of the
shop tasks in all of eight tries [25]; and the same named model changed within months [26]. *How sure:* found; both are older
models. *Roadmap:* F-1126 split into two suites and brought forward, because it is the only item that measures this.

**Present Studio tests.** 177 files, about 41,600 lines; by a rough search about 49 touch hand pages. They stay as long as the
page stays. *Proposal:* tests of frozen pages leave the check that blocks pull requests and run weekly, after the maintainer has
approved the list (F-1239). This helps the backlog without weakening a test of anything that stays.

## 6. Learning, access, clusters, documentation

- **Access.** Blind and weak-sighted readers want structure, ways to move around and descriptions at several levels, not one
  caption [27]. Text made by the engine serves them, the model and the export at once (F-1466). *Found with 13 readers.*
- **Models read charts badly when these mislead**; tables help [28]. So a picture for the model never replaces the numbers. I found
  nothing on colour pictures of 3D fields. *Thin.*
- **Clusters.** An agent has no reason to compute locally, so F-848 gains weight, but its run dialog falls away.
- **Documentation.** General overviews for agents did not raise success and cost over 20 percent more, while exact instructions were
  followed [29]. Help belongs in short tool descriptions and refusals. *Found, for programming tasks.*

## 7. The strongest case against

Pointing is faster than describing. In a study of editing, direct manipulation combined with a model was 50 percent faster than
chat alone, with prompts 72 percent shorter [30]. Most of simulation is small repeated change: a little more angle, a finer
wall, again. In words each step costs seconds, money and a chance to be misunderstood. A person who no longer sets anything up
may also stop seeing what is wrong, the skill that matters most here. The program would depend on a service whose price and
behaviour others decide. And the hand pages exist and are tested, while the replacement has no users yet.

What speaks for the direction nonetheless: pages nobody wants to maintain are expensive; the maintainer already works through
Claude; and the plan is not "chat only", because camera, clock and selection stay in the hand. The case hits the end of hand
set-up, not the windows. **My recommendation:** the case file and the command line stay as the full way without a model, and one
value of a set-up can be changed in a window (part of F-1461). Remove the case editor last, and only on measured evidence.

## 8. When to say it was wrong

The maintainer agreed to these limits on 2026-12-26, before the trial; none comes from a source. The trial uses ten tasks, five known
ones and five the maintainer brings, some done on the old pages as well.

**Stop or turn back if one of these is true:**

- A held control is moved by Claude once, or the maintainer cannot say who moves what in two of the ten tasks.
- For looking around (camera, time, value) the maintainer has to ask Claude because the hand cannot do it.
- The right window comes at the first request in fewer than 8 of 10 tasks, or in five repeats of one task the result is right fewer
  than 4 times.
- From sentence to right window takes longer than on the old pages in more than half of the tasks compared.
- A value from an unfinished, unconverged or runaway run is shown without a mark.

**Go on with the windows, but keep the hand set-up, if:**

- Of six planted wrong set-ups the maintainer notices fewer than on the old pages.
- After two weeks the maintainer still opens the old case page by choice in more than a fifth of the sessions.

One person's trial cannot show how beginners fare. Before the case editor goes, at least five people who do not know the program
should try three tasks each.

## 9. What it means for the roadmap

Now: the proof; the guards that make sense anyway (F-1456 to F-1460, F-1463); the required check for pull requests; the fan on finer meshes
and the coupled entry of the structural solver. After a yes: permission, assumptions, several clients, then comparison and
structural pictures, then removal page by page (F-985). Ten items are retired, all of them built for hand navigation or parts
that no longer exist.

## Not established

How often a model sets up *our* cases wrongly; how people share a 3D view with a model; whether beginners learn from it; what a
session costs. The page listing which client supports what could not be read by machine. Study [2] was read in the university's
account, not in the journal.

## Sources

Read in full or in the part cited, unless noted. "Abstract" means only that was read.

1. Subramonyam and others, the gulf of envisioning, <https://arxiv.org/abs/2309.14459> (abstract)
2. Wharton on Bastani and others, <https://knowledge.wharton.upenn.edu/article/without-guardrails-generative-ai-can-harm-education>
3. MCP Apps, 2026-01-26, <https://raw.githubusercontent.com/modelcontextprotocol/ext-apps/main/specification/2026-01-26/apps.mdx>
4. MCP Apps overview, list of clients, <https://modelcontextprotocol.io/extensions/apps/overview>
5. Small models for tool calls, <https://arxiv.org/abs/2511.22138> (abstract)
6. Advanced tool use, <https://www.anthropic.com/engineering/advanced-tool-use>
7. Claude Code and MCP, tool search, <https://code.claude.com/docs/en/mcp>
8. Interaction paradigms in scientific visualisation, table 1, <https://arxiv.org/abs/2604.27996>
9. MCP 2026-07-28, changes, <https://modelcontextprotocol.io/specification/2026-07-28/changelog>
10. MCP 2025-06-18, lifecycle, version negotiation, <https://modelcontextprotocol.io/specification/2025-06-18/basic/lifecycle>
11. UrbanWind-AgentBench, <https://arxiv.org/abs/2611.19385> (abstract and parts)
12. EasyFoam, <https://arxiv.org/abs/2611.14525>
13. CFDLLMBench, <https://arxiv.org/html/2509.20374v2>
14. Bansal and others, <https://arxiv.org/abs/2006.14779> (abstract)
15. Buçinca and others, 199 people, <https://arxiv.org/abs/2102.09692> (abstract)
16. Kim and others, 404 people, <https://arxiv.org/abs/2405.00623> (abstract)
17. Vaccaro and others, <https://pmc.ncbi.nlm.nih.gov/articles/PMC11659167/>
18. Measuring agent autonomy, <https://www.anthropic.com/research/measuring-agent-autonomy>
19. When should users check, CHI 2026, <https://arxiv.org/abs/2510.05307> (abstract)
20. Woods and Sarter, NASA/CR-1998-207061, <https://ntrs.nasa.gov/citations/19980016965> (the passage on three factors)
21. Horvitz, principles of mixed initiative, 1999, <https://www.interruptions.net/literature/Horvitz-CHI99-p159-horvitz.pdf>
22. Willison, the lethal trifecta (opinion), <https://simonwillison.net/2025/Jun/16/the-lethal-trifecta/>
23. Agents rule of two (opinion), <https://ai.meta.com/blog/practical-ai-agent-security/>
24. OWASP LLM01, <https://genai.owasp.org/llmrisk/llm01-prompt-injection/>
25. τ-bench, <https://arxiv.org/abs/2406.12045> (abstract)
26. Chen and others, changing behaviour, <https://arxiv.org/abs/2307.09009> (abstract)
27. Zong and others, <https://arxiv.org/abs/2205.04917> (abstract)
28. Misleading charts, <https://arxiv.org/abs/2502.20503> (abstract)
29. Context files for coding agents, <https://arxiv.org/abs/2602.11988> (abstract)
30. DirectGPT, <https://arxiv.org/abs/2310.03691> (abstract)
