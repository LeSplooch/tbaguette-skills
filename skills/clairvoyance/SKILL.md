---
name: clairvoyance
description: Use before executing a request, accepting a plan, design, metric, or document as given, or trusting a subagent report, dashboard number, or recalled fact; when repeated fixes fail, requirements conflict, options all look alike, or an approach came from the first file opened; when asked for the big picture or gaps; or before closing a run. Covers auditing the frame, eight directions and moves, cross-discipline lenses, bounded project orbits, observations, and routing findings to a gate.
user-invocable: true
argument-hint: "[sweep|orbit|imagine|lens <name>|seat <chair>|behind|under|above|beside|ahead|against|outside|around|repertoire|route]"
---

# Clairvoyance

## Overview

This library is a machine for doing the stated thing well. Every skill in it is sharp about its own stretch and all of them are pointed inward at the request: reproduce it, scope it, plan it, test it, prove it, land it. Run correctly, that machine produces an excellent implementation of whatever arrived in the first message. It has no organ for noticing that what arrived in the first message was the wrong thing to build — or that the plan, the metric, the decision, or the project it arrived inside was the wrong thing to stand on.

That is the gap this fills, and the name is a claim about the mechanism rather than a boast. Clairvoyance is *clear sight*, not prophecy. Nothing here predicts anything. It makes visible what was already there and unlooked-at — in the request, underneath it, around it, and in the whole it is a part of — because the reason it went unlooked-at is not that it was hidden. It is that the request came with a frame, and you accepted the frame in the first sentence you wrote back.

The frame is invisible for a specific reason worth stating plainly: **it is made of the requester's own vocabulary, and you inherit it by answering in their words.** "Add a retry to the uploader" hands you three commitments before you have thought anything — that there is one uploader, that retrying is the remedy, and that the failure is transient. Every skill in this library then executes flawlessly inside all three. A request is only the commonest carrier: a plan carries its author's judgments compiled out, a number carries its instrument, a project carries a purpose nobody has compared to its behaviour lately. Anything that arrives with a frame it did not announce is this skill's object.

People ask for this as "God's view", and the phrase is right about what it wants and wrong about what exists. There is no seat that sees everything. The view from above is assembled from several partial seats, chosen on purpose — and it is bounded, or it becomes the most sophisticated available way of not finishing. The counterweight this needs is `managing-scope-drift`, and it is not an opponent. It is the other half. The rule that makes both true at once is the whole discipline here: **seeing more is free; doing more is not.**

## When to use

- A request is understood, and the next action would be to start executing it.
- Before proposing a design — the one moment when a reframe is nearly free.
- Before a plan is executed, a decision relied on, a number acted on, a document sent, or a pattern followed because it is how things are done here.
- The third fix for the same bug did not hold, or the hypothesis list is empty.
- Two requirements look incompatible and a trade-off is about to be split.
- Every alternative — or every idea — generated so far has the same shape as the first one.
- The approach came from the first file you opened, or a plan is about to be executed exactly as written by someone who did not write it.
- Someone asks for the big picture, what a project is missing, what else could be done, or what they are not seeing.
- A run is closing, and what it noticed in passing is about to die with the context.
- A sweep is being asked for by name — someone wants the space around this, not the thing itself.

Bounded against its neighbours, because the overlap is real and filing this wrong makes it useless:

- **Not for** generating other answers to a settled question — `steelmanning-alternatives` owns option generation, and it operates on a candidate that already exists. This runs before there is one, and it questions the *question*. An `imagine` pass produces candidates for that skill to work on; it does not choose among them.
- **Not for** attacking a finished artifact — `red-teaming-your-own-work` owns adversarial review, and it asks whether the thing is wrong. This asks whether the thing is the point.
- **Not for** turning an idea into an approved design — `scoping-before-building` owns that, and this feeds it. A sweep that produces a reframe hands it to the design gate; it does not skip one.
- **Not for** enumerating adversaries — `threat-modeling` owns the actors who want this to fail, and the actor pass here hands off the moment it finds one.
- **Not for** justifying work nobody asked for. `managing-scope-drift` still governs everything a sweep, an orbit, or an idea makes you want to do, and it wins.

## In thirty seconds

The whole method, in five lines. The rest of this file is those five in full.

1. **Name the frame.** What is the object — a request, a plan, a number, a project, the run you are in — and where did its frame come from? An approach whose rejected siblings you cannot name was not chosen; it was inherited.
2. **Restate it without its own nouns.** If you cannot, you have not understood it. If you can, the alternatives are usually visible in the restatement.
3. **Look where the tell points.** One direction for a small change, three for an ordinary one, all eight for a campaign. No tell fires, no sweep.
4. **Name the observation that would tell two readings apart**, and go and look. A reading nothing could distinguish from its rival is not a finding.
5. **Route everything** — to a gate, the ledger, the record, or a discard with a reason — before anything acts on it. Then say what you found in one line, or say you found nothing in one line.

| The tell | Look | With |
|---|---|---|
| The request names a mechanism, not an outcome | behind | ideal final result, why now |
| A third fix failed; the bug moved; a parameter does nothing | under | key assumptions check |
| The second or third time this shape has come up | above | the reference class by shape |
| The change touches something else's boundary, or another writer is in the tree | beside | flows across the boundary |
| Easy now, permanent afterwards; the radius is live | ahead | pre-mortem, pace layers |
| A fourth special case just arrived | against | via negativa, do nothing |
| The problem feels novel | outside | the stranger's first question |
| More than one owner; a date, budget, or audience the request never named | around | show me the incentives, the empty chairs |
| A number is about to be acted on | under | Goodhart, the ruler measures the hand |
| Asked for the big picture, or arriving on inherited work | `orbit` | one lens per pane |
| Every idea so far has one shape | `imagine` | the divergence lenses |

## Sight is free. Action is not.

This is the pin. Without it, a skill about seeing more is an engine for scope inflation with a nice name, and every observation it produces arrives already feeling like a mandate.

A sweep — one bounded pass, sized by the table further down — produces **observations**. It does not produce work. Neither does an orbit, and neither does an idea: an idea is an observation about the possibility space, and it routes exactly like a finding about the request. Every observation gets routed into exactly one of four places before anything is acted on, and being routed is not optional — an observation that skips the table is scope drift wearing a costume.

| Route | When | What it becomes |
|---|---|---|
| **Back to the gate** | The observation changes what should be built | Reopen the phase that owns it — usually design. The spec changes visibly, and the approach that lost stays written down |
| **Into the ledger** | The observation changes what would count as done | A new acceptance line, watched failing once like any other, per `finishing-what-you-started` |
| **Into the record** | It is real, and it is not for today | A ruling in the run record, and an input to `offering-the-next-move` at close. This is where most of them go, and where every idea goes |
| **Discarded, with a reason** | It is interesting and it is not true, not yours, or not worth it | One line saying why. A discard with no reason gets re-derived by the next session |

Two things follow that are easy to skip. **Nothing is acted on straight out of a sweep** — not even the obviously-correct finding, because "obviously correct" is exactly how the frame felt an hour ago. And **the third row is the common case**, not the consolation prize. A run that routes everything to the first row is not perceptive; it is one that has decided the request was wrong seven times in an afternoon.

Then the rule that outranks all four rows: **a sweep is never a reason something did not ship.** "I looked into it and the request was the wrong shape" is the most sophisticated available form of not doing the work, and it is indistinguishable from insight right up until someone asks where the deliverable is. `finishing-what-you-started` still governs; a reframe raised and declined leaves the original ledger fully owed.

The table says *where*; it does not say *when*, and one class of observation cannot wait for the close. A live vulnerability, a data-loss path, or a false premise the current work is already standing on is not a row-three finding that happens to be serious — it is an interruption, and `managing-scope-drift` owns the judgment about which observations earn one. Severity sets the timing; the routing table still sets the destination.

One row has a second home. A discard whose lesson would hold in a repository you have never seen is not only a discard — that is exactly what `tending-tbaguette` queues, and the two sentences it costs are cheaper now, while the reasoning is still in front of you, than the reconstruction later.

## Where the frame comes from

Five sources, roughly in descending order of how much they steer. Visibility runs the other way and does not run cleanly: the last one below is both the least visible and among the strongest, which is what makes it worth its own entry.

1. **The request's vocabulary.** Every noun is a commitment and every verb is a chosen remedy. This is the strongest frame and it operates before you have made a single decision.
2. **The first file you opened.** Orientation is not neutral. The module you read first supplies the model you will fit everything else into, and if you opened the wrong one, every subsequent read confirms it — `orienting-in-unfamiliar-code` is about doing this well, not about doing it without consequence.
3. **The codebase's existing pattern.** "How it is done here" answers a question nobody asked out loud, and the answer is usually right, which is what makes the times it is wrong so expensive.
4. **The previous turn.** Yours. An approach adopted three responses ago is now a premise, and nothing in the transcript marks the moment it stopped being a choice.
5. **A report you did not produce.** A subagent's conclusion, a tool's output, a search that came back empty, a dashboard number, a plan handed to you already written, a memory from a session you do not remember. Each arrives as a finding with its framing already compiled out — which is the same shape a request has, and it is trusted more, because it looks like evidence rather than like a choice. A plan is the sharpest case: executing one exactly as written is correct discipline and also means adopting every judgment its author made without ever seeing one of them.

The tell for all five is the same and it is worth learning: **you can state what you are doing but not what it is instead of.** An approach whose rejected siblings you cannot name was not chosen. It was inherited.

### Two frames disagreeing is the cheapest sight there is

They are five sources, not one frame, and they do not always agree. The request's vocabulary says *retry*; the codebase's pattern says everything here is idempotent and retried at the edge. The subagent's report says the parser is at fault; the file you opened first says the parser has one caller.

A disagreement like that is worth more than any sweep you could run on purpose, because the noticing has already been done for you — you did not have to step outside the frame, two frames stepped outside each other. It is also the easiest thing in this file to walk past, because the reflex on meeting one is to pick the more authoritative source and move on. Do not pick. **A conflict between two frames is a finding before it is a question to settle**, and the move it hands to is the fifth one below — name the observation that would tell the two apart, then go and look.

## What can be swept

The method was written for a request, and a request is one instance of the general case: anything that arrives carrying a frame it did not announce. What changes per object is where its frame comes from, when a look is cheap, which direction pays first, and where a hit goes. [reference/objects.md](reference/objects.md) has each in full.

| Object | Frame from | Cheap moment | Look first | A hit goes to |
|---|---|---|---|---|
| A request | its vocabulary | before a design exists | behind | the design gate |
| A bug report | the report's wording | the third failed fix | under | back to reproduce, as a hypothesis |
| A plan | its author's unwritten judgments | before task one | under, then against | the plan, never the task |
| A design or spec | the first approach proposed | before the yes | against, beside | the gate |
| A decision or ADR | its dated premises | when relied on | ahead, read backward: what changed since | `revalidating-decisions` |
| A number, report, or dashboard | the instrument | before acting on it | under | a tier mark, per `calibrating-confidence` |
| A document | the reader it assumed | at *frame the reader* | beside, ahead | the draft |
| A codebase or pattern | "how it is done here" | the fourth special case | above, against | the record, or an ADR |
| A project | its charter vs. its behaviour | the orbit moments | around, then all eight | the orbit record |
| A conversation | your own previous turns | a conviction grown without evidence | under | said out loud, once |
| The run itself | the track and envelope chosen at the start | a stop condition, or a third failure of one shape | against, under | the phase log, as an envelope change |

Two rows carry a warning. A hit on **a codebase** is an observation about the pattern, routed to the record — never a refactor started from inside a sweep. A hit on **the run itself** can only ever be an envelope change written down — never a silent downgrade, because the part of a run that most wants to be finished is the part reading this.

## Directions, moves, lenses, orbit, and delivery

Read the companion guides in `reference/` for anything past the thirty-second pass:

- [reference/directions.md](reference/directions.md) — the eight directions, seven moves, looking for absences, lenses, orbit, imagine, sizing, run placement, delivering sight, and null results.
- [reference/lenses.md](reference/lenses.md) — catalogue of borrowed lenses and their viewing seats.
- [reference/orbit.md](reference/orbit.md) — stepping back to inspect the whole project from above.
- [reference/objects.md](reference/objects.md) — sweeping plans, decisions, numbers, documents, and runs.
- [reference/track-seats.md](reference/track-seats.md) — where clairvoyance sits in each track.
- [reference/self-application.md](reference/self-application.md) — the sweep run on itself.

## Commands

Invoked directly, this skill takes a verb. With none it runs `sweep`, which is the whole method: size by amplitude, select by tell, route everything it finds. A `sweep` with no target sweeps the run itself — the tree as it stands, the last report, and the next action they imply — not the whole project, which is an `orbit`.

| Command | Does |
|---|---|
| `sweep [target]` | The default. Name the frame and its sources, run the directions the tells select, route every observation. Ends by naming what it found, or by saying it found nothing |
| `orbit [project]` | The whole from above: seven panes, about five hundred words, at most three findings, at a named moment. [reference/orbit.md](reference/orbit.md) |
| `imagine [target]` | Bounded divergence: three or four candidate-producing lenses, at most five ideas, each with the observation that would tell whether it is worth anything, ranked by the cost of finding out and delivered under one question |
| `lens <name>` | One instrument from [reference/lenses.md](reference/lenses.md), by name, applied to the thing in front of you |
| `seat <chair>` | One look from a named seat — the operator at 3 a.m., the auditor, the integrator, the customer's customer — at what that person notices first. The roster is at the end of the lenses file |
| `behind` · `under` · `above` · `beside` · `ahead` · `against` · `outside` · `around` | Run that one direction regardless of what the tells say. Useful when you already know which way to look, and as a second opinion on a sweep that came back empty from a direction you doubt it really tried |
| `repertoire` | The move on its own: name what you are about to do, name its family, name a family you have not sampled. Cheapest thing here and the one worth running most often |
| `route` | You already have an observation and need it placed. Run it through the four-row table and write the line it earns — including the discard, with its reason |

`sweep`, `orbit`, and `imagine` are bounded by the amplitude table. The single-direction verbs, `lens`, and `seat` are deliberately not, because asking for one by name means a tell already fired for you.

## Refuse

Category defaults, not bans. Each can be right in a specific run — reaching for one when the alternative was available means the sweep was performing rather than seeing.

- A sweep on a request whose frame you have not stated. You cannot look outside a box you have not drawn.
- Eight directions on a two-line change.
- A reframe delivered as a correction to what the person meant.
- An observation acted on without passing the routing table.
- A sweep run because the work inside the frame turned out to be hard or boring. That is avoidance with a method attached, and it feels identical from the inside.
- A finding kept because it is interesting. Interesting is not a route.
- A second sweep on the same frame with nothing changed in between.
- A sweep, or an orbit, during an active incident, before the harm has stopped.
- Novelty preferred because it is unexplored. The unexplored path is worth *considering*; it is not worth *choosing* on that ground.
- An orbit as a mode, a habit, or longer than its five hundred words.
- An idea delivered without the observation that would test it. That is a wish.
- A lens run because it is in the catalogue rather than because its tell fired.
- An *around* finding about what someone wants. Motive is a question, never a finding.

## Common mistakes

| Symptom | Real cause |
|---|---|
| A brilliant reframe, delivered after the design was approved and built | The sweep ran at review instead of before design, which is where it was free |
| Every sweep produces three findings | The pass is being scored on yield, so it finds what it needs to find |
| The user got a paragraph of alternatives they did not ask for | The sweep's output was published instead of routed; only one of four routes ends at them |
| A sweep found the real problem and the run built it anyway | Routed to the record when it belonged at the gate — or the gate was skipped because reopening it felt expensive |
| The same reframe raised three times in one run | It was declined, and declining was read as not-yet-understood |
| Seven directions came back empty and the eighth was stretched to say something | The null rule was never accepted; empty was treated as a failed pass |
| An unattended run quietly built something other than what was asked | A reframe was self-approved. The one thing this skill's output cannot do without a human |
| The sweep became the work | No bound. One pass at a named moment is the whole shape; a mode has no exit |
| Nobody can say why an interesting finding was dropped | Discarded with no reason, so the next session re-derives it and drops it again |
| The alternatives all had the same shape | The frame was never named, so every option was generated inside it |
| Two readings of the request were argued for a page and neither won | No discriminating observation was named, so there was nothing either reading could have failed |
| The sweep was excellent and the thing that was asked for never shipped | A reframe is not a delivery. The original ledger stayed owed the whole time |
| The orbit proposed a different project | A finding above the level of a rule was routed to the gate instead of the record |
| Five ideas, all plausible, none checkable | The imagine pass skipped the discriminating observation; it produced wishes |
| A plan was swept task by task and nothing was found | The object was wrong: the frame is in the plan's judgments, and a task cannot see them |
| A number was acted on, and the instrument had never run | The measurement was swept as a request would be, without a measurement lens |

## Red flags

- "What you actually want is..."
- "While we're in here, this whole approach is wrong."
- "Let me think about this more broadly first" — with users currently broken.
- "This is a really interesting adjacent problem."
- "They said no, but I don't think they understood the implication."
- "The sweep didn't find anything, let me look harder."
- "It's technically out of scope, but it's obviously better."
- "I'll just do the reframed version, it's the same amount of work."
- "Nobody's around to approve the reframe, so I'll use my judgment."
- "I know why they asked for this" — said about a person who is available to be asked.
- "The interesting finding here is really the deeper question" — said with the deliverable unfinished.
- "Both readings are defensible, so let me lay out the case for mine" — with no observation named that either one could have failed.
- "From a God's-eye view, this project should really be..." — one seat, claiming to be all of them.
- "Here are twelve ideas" — none of them with a way to find out.
- "Let me run the full orbit before I touch this" — on a two-line change.
- "They clearly want..." — about someone's motive, in an *around* finding.
